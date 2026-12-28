# Plan: tiles that come while a map scrolls

Status: a design, for [#131](https://github.com/va1erian/bitstudio/issues/131). Nothing of it is
built. The numbers marked *measured* come from throwaway scripts over the maps and sheets of
Emberfall and Clay Rally; they count tiles as the packer does, to within one for each sheet. Those
marked *estimated* are worked out from what the runtimes send today, and are to be measured first.

## In short

- A tile sheet can name the maps it is drawn for. Then it takes only as much video memory as one
  screen of those maps needs, and its tiles are sent as the map scrolls.
- **Each tile has one fixed place in video memory, which it shares with tiles that are never near
  it.** The build works the places out. So a cell never changes its value, nothing is counted
  at run time, and `SHEET.at(n)` still works.
- It fits: Emberfall's 21 larger sheets need 6% more places than the fullest screen has tiles at
  worst on a Mega Drive, and 10% on a Super Nintendo. *measured*
- A stage with a map of Emberfall gets about 190 to 210 tiles free (median), at most 400. *measured*
- **It does not make Emberfall's fullest stages smaller on a Mega Drive**: those are fights now, with
  one painted screen each. What it gives there is room in the areas.
- Four steps. The first is small, needs no runtime, and tells every project what it would win.

## What it would win

Tiles of the playfields and, on a Mega Drive, of sprites, without letters. *measured*

| | Mega Drive, of 1536 | Super Nintendo, of 1024 |
|---|---|---|
| Emberfall, fullest stage of all | 1182 → 1182 (`IN_WOODS`, a fight) | 899 → 826 (`ON_TITLE`) |
| Emberfall, fullest stage with a map | 1124 → 866 | 899 → 663 |
| Emberfall, `IN_BRIGHTHOLM` | 1061 → 662 | 881 → 479 |
| Clay Rally, `AT_QUARRY` | 1257 → 1035 | 1005 → 777 |

The second row has the fullest such stage before, which is `IN_LATE_HEARTHROW` on the Mega Drive and
`AT_RUINS` on the Super Nintendo, and the fullest one after, `AT_RUINS` on both. Sheets of one screen or little more (`house`, `parlour`,
`cabin`, `deck`, `tower_top`) win nothing and should not ask for it.

The table in #131 is older, and counts too little: `rivet size` looks at the numbers in a map, and
does not know that Emberfall and Clay Rally draw the tops of things from a second place in the same
sheet. `village` has 547 tiles around a screen of a Mega Drive, not 422.

So nothing needs this today but Clay Rally on the Super Nintendo, at 99%. It pays for games to
come, and for areas that are to be richer than now.

## In a game

```rust
let VILLAGE_MAP = map("maps/village.map");
let VILLAGE = tiles("gfx/village.png", VILLAGE_MAP, 928);
let RUINS = tiles("gfx/ruins.png", TOLL_BRIDGE_MAP, 672, OLD_SHRINE_MAP, 672);
```

After the file come the maps that it is drawn for. A number after a map says that the map is
drawn a second time, so many tiles further on in the sheet, as `sheet.from(928)` does. All else
stays as it is:

```rust
back.part(x, y, w, h, VILLAGE_MAP, VILLAGE);
front.part_over(x, y, w, h, VILLAGE_MAP, VILLAGE.from(928));
back.put(x, y, VILLAGE.at(VILLAGE_MAP.at(x, y)));
```

A map that goes on at its other edge, as Clay Rally's world does, says so in its file with a line
`# wraps`. It cannot be the rule for all maps: with it the median that a stage of Emberfall wins falls
from about 200 tiles to 70, as the opposite edges must then never share a place. *measured*

There are two rules for the program, both checked by the PC while it runs:

1. **What is on the screen and what is drawn beside it fit in 4 tiles to the left and right
   of the screen, and in the 32 rows of a playfield.** Emberfall draws 1 tile beyond the screen
   and Clay Rally 4. A margin of 4 for all costs about 25 places more than 1 does, and 52 at most, so
   nobody has to choose. *measured*
2. **Tiles that a map does not have there are in a sheet of their own.** An opened chest or a cold
   hearth may be put anywhere, so its tiles always have to be there. Emberfall does this already, with
   `DEAD_HEARTH`, `DARK`, `BEAM` and `BRIDGE_FALL`.

## Places

The packer gives every tile of such a sheet a place, a number from 0 on:

1. Take each position of the window from rule 1, on every map of the sheet.
2. Two tiles that are in one of these windows together must not have the same place. Mirrored tiles
   are one tile, as they are today.
3. Go through the tiles, the one with the most different places among its neighbours first,
   and give each the lowest place that none of them has (DSATUR). Ties go to the lower number,
   so that a build always gives the same ROM.

The sheet then takes as many tiles in video memory as there are places. To the packer it is a smaller
sheet, and all rules for stages hold: one place in all stages, letters behind the pictures.

| *measured* | tiles | fullest window | places |
|---|---|---|---|
| `village`, Mega Drive / Super Nintendo | 807 | 547 / 501 | 565 / 532 |
| `castle` | 758 (one less in a build) | 541 / 507 | 541 / 507 |
| `mountains` | 764 | 403 / 375 | 429 / 391 |
| `brightholm` | 835 | 432 / 429 | 436 / 433 |
| `cave`, the worst on the Super Nintendo | 598 | 363 / 332 | 378 / 364 |
| `quarry` of Clay Rally, which wraps | 899 | 607 / 546 | 677 / 671 |

`quarry` is the worst by far, 12% and 23% above its window, and still saves 222 tiles or more.

Recoloured copies, such as a village by night, have the same tiles in the same order, and get the same
places.

### Why not places that are given out at run time

The rooms for sprite frames work that way, and it would need no place too many. But a tile is in many
cells, and all of them would change their value when it gets another place. The runtime would have
to count the cells that show each tile, in both playfields, whenever one changes. `SHEET.at(n)` could
return no number that stays true, and Emberfall uses it to draw again what a window has covered.
Fixed places cost up to 10% more than the window, and 5 to 23% in the two maps that wrap, but none of
that.

Letting the runtime follow the scroll and draw the map by itself was the other idea. It would have to
know the map of each playfield, and games change what a map shows: light, water, levers.

## What the runtime does

`Assets` gets, for each cell of such a sheet, the number of its tile in the ROM (its *source*), beside
the cell itself. These sheets come first in the table of cells, so a cell belongs to one exactly when
its number is below a limit, and no operation needs a new argument for it.

In work RAM there are two things: for each place the source that it holds, and a bit for each place
that waits to be sent. Together that is 2 bytes and a bit for each place, about 1.2 KB in the fullest
stage of Emberfall.

- **`MapLine`** looks up the source of each cell too. If the place holds another one, it notes the
  new one and sets the bit. If not, which is nearly always so, it goes on.
- **A new operation, `Tile (cell U16) -> U16`**, does the same for one cell and returns its value.
  `SHEET.at(n)` calls it for these sheets only. So whoever asks for a tile gets it sent, and a program
  that has none of these sheets has none of this.
- **`Stage`** forgets what the places hold.
- **`EndFrame`** sends what waits, before the rows and the list of changed cells.

A bit cannot be set twice, so there is no queue that could be full, and a tile that is asked for and
replaced in the same frame is not sent.

On a PC `MapLine` does not exist. There the prelude draws cell by cell, and `Tile` alone does the work.
Its video memory has the same places, as a sheet may have more tiles than fit in it.

### Time

New tiles for one step of the camera by a tile, both playfields together: at most 37 in Emberfall and
41 in Clay Rally. *measured*

- **Super Nintendo:** one DMA for each tile. As for sprite frames, that costs as much as two tiles of
  the 120 that a blank has, so 41 tiles take 82 of them. *estimated*
- **Mega Drive:** a DMA for a single tile costs as much as five of the 160. The processor
  copies one in eight `move.l (a0)+,(a1)` of 20 cycles and a command, nearer to three. So 41 tiles
  take 120 to 200 of the 160. *estimated*
- Both games spread a step over 3 or 4 frames, which leaves 10 to 15 tiles for each. Walking
  aslant doubles that.

**If too much waits:** what comes with a step is not on the screen yet. So the rows and changed cells
wait for the tiles, as they do for letters, for no more than two blanks; the picture is not late. The
tiles share the blank with sprite frames, and go first, as the last picture can stand still for a
frame, while a hole in the ground is seen.

**If very much waits**, as after `warp`-like jumps: more than two blanks can take means that much of the
screen is new. `EndFrame` then turns the picture off until all is sent, as `screen.stage` does. A full
window of 547 tiles takes one or two frames then on either console. *estimated* A game that goes dark for a
door, as Emberfall does, shows nothing of it.

### Cartridge

- 2 bytes for each cell of the sheets: 57 KB for Emberfall's 21, and 20 KB for its six recoloured
  copies, unless those share the table of the first, which they should. There are 145 KB left on the
  Mega Drive. *measured*
- **These tiles cannot be packed**, as a blank has no time to unpack them. With `pack_pictures` the 397 KB
  of the 21 sheets would stay as they are, where they would shrink to about half. So a full cartridge
  gets up to 210 KB fuller. A project chooses for each sheet.

## The open questions of #131

| | Answer |
|---|---|
| `back.put` with a tile known only at run time | `SHEET.at(n)` sees to it that the tile is there. Its value is fixed, whenever it is asked for |
| Tiles that programs change themselves | A sheet of their own, always loaded, or a recoloured copy, which has the same places. Emberfall's grey and lit cities are such copies, each in its own stage |
| The whole screen at once | The picture goes off until all tiles are there, one or two frames |
| Two playfields that scroll apart | Each with a sheet of its own just works, as sheets share no places. **One sheet on two playfields that scroll apart is not possible**: its places are worked out for both at the same spot of the map |
| How to ask for it | The maps after the file in `tiles(...)`, for each sheet |

## What the PC reports

For every cell the PC notes the source it was given. If a cell on the screen shows a place that holds
another one by now, it stops, as it does for sprites without a room:

> `VILLAGE` shows a tile at 12, 7 that another one has replaced. Is it drawn more than 4 tiles beside
> the screen, or where its maps do not have it?

The consoles would show the wrong tile. That is why the check is not left to them.

At build time these are errors with a position: a map with a cell that the sheet does not have, also
after the number behind it is added, and a map of blocks larger than 8 pixels.

## Steps

Each is a pull request, and after each one the rest may be left.

1. **The places, and what they save.** The planner in `rivet-assets`, `tiles` with maps, `# wraps`, and
   the lines in `rivet size` and the memory panel: "807 tiles, 565 with streaming". The number after
   a map also puts right what it tells of tops today. Nothing is streamed yet. *Small to medium.*
2. **How long it takes.** A test program on both consoles that sends 41 tiles a step beside a list
   full of sprites, letters and changed rows. If a Mega Drive cannot do it within the frames of a step,
   this ends here, and the numbers go into this file. *Small.*
3. **The language, the PC and both consoles.** `Tile`, `MapLine`, the tables, `EndFrame`, and the
   report of the PC. *Large.*
4. **The examples.** Clay Rally first, as it is fullest, then the areas of Emberfall, measured
   again. *Medium.* Emberfall draws a whole area cell by cell when it is entered; with
   `part` that gets faster too.

## Tests

- **Places:** no two tiles of any window share one, checked on every map of the examples; the same input
  gives the same places.
- **Pictures:** a map is scrolled in all eight directions, across its edges and aslant, and every frame
  is compared with the same program without streaming, on the same machine. So too with a map that wraps, with
  a sheet for two maps, and for a jump across the map.
- **Late frames:** the walks of `emberfall/smooth.rs` and those of Clay Rally at 3.1 pixels a frame have
  to be no later than now.
- **Together:** with streamed sprites, letters, a canvas and lines in the same blank, nothing waits
  for ever.
- **The PC** stops for a tile drawn too far away, and for one in the wrong place.
- **ROMs without such sheets stay the same**, byte for byte.

## To decide

1. **Is it worth it now?** Only Clay Rally on the Super Nintendo is nearly full. I would do steps 1
   and 2, which are small, and go on when a game wants the room.
2. **Is a picture that goes off for a moment after a jump all right?** The alternative is that the last one
   stays for the 9 to 17 frames that it takes otherwise, with wrong tiles in it. *estimated*
3. **`tiles("gfx/village.png", VILLAGE_MAP, 928)`, or something wordier?** It is short, and like the
   number of rooms in `image`; but a bare number does not say what it means.
