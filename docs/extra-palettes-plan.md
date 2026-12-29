# Plan: more palettes on the Super Nintendo and the PC

Status: the palettes are there. A Super Nintendo and the PC have 7 for tiles and 4 others for images,
and a picture can have a [version of its own](language.md#files-for-a-machine) for them, as nearly all of
[Emberfall](../examples/emberfall) do. **Variants**, below, are still a plan. What the study says of today is
of the time before.

## In short

- A Super Nintendo can show 8 palettes on the playfields and 8 others on sprites.
  Rivet uses 4 for both, as many as a Mega Drive has. Its own limit is all that
  stands in the way; the PC draws in software.
- Tiles, maps and frames can stay the same on every machine, byte for byte, while only the
  number of a palette in a cell or a sprite differs.
- **Worth it: variants.** Houses with roofs of their own colour, and people in other
  clothes. A Mega Drive shows a variant in the colours it has now.
- **Not worth it: closer colours.** Palettes fitted to the renders are nearer to them in
  numbers, but the picture gets duller, and over half of the gain needs no more palettes.
- **Worth it, as was found later: colours between those of the game.** The pictures of Emberfall for a Super
  Nintendo are blends of its own bright colours. They are no nearer to the renders and stay as vivid, but have a
  shade where a Mega Drive has a pattern of dots. That needs other pixels, so each machine has its picture.

## What each machine can do

jgenesis paths are below `backend/` at the revision pinned in `Cargo.toml`.

| | Playfields | Sprites | Source |
|---|---|---|---|
| Mega Drive | 4, shared with sprites | the same 4 | 64 colours, `genesis-components/src/vdp.rs:40`; two bits in a cell, `vdp/render.rs:961` |
| Super Nintendo | 8 | 8 others | 256 colours, `snes-core/src/ppu.rs:35`; three bits in a cell, `ppu.rs:754`; three bits in a sprite, `ppu/sprites.rs:319`; sprites use the second half, `ppu.rs:2066` |
| PC | any number | any number | `crates/rivet-pc/src/video.rs` |

At the time of the study a Super Nintendo had the same 64 colours in both halves, so 128 of the 256 were
never used and 64 were there twice.

## What it looks like

`python tools/emberfall_art/palette_study.py` makes these pictures from the renders of
[Emberfall](../examples/emberfall). Each pixel keeps its entry in its palette, but
for the last row of the people.

Three roofs in palettes of their own, with the tiles of the red one:

![The village with a red, a blue, a green and a yellow roof](images/palettes_roofs.png)

People in the one palette they share now; the same pixels with a palette for each,
fitted to the renders; and drawn anew for 15 colours of their own:

![Six people in a shared palette, in their own, and drawn anew](images/palettes_people.png)

Fitted colours make them softer, not better: the shared palette was chosen for contrast.
Drawing them anew gives more shades, but then the pixels are others, and a Mega Drive
would need a sheet of its own. So for people, too, the use is in variants: a second
guard in green, a hero whose cloak shows what they wear.

The ground of the village: on a Mega Drive, on a Super Nintendo today, and with 7
palettes whose colours are the mean of the renders:

![The village in the colours of a Mega Drive, of today, and of 7 palettes](images/palettes_village.png)

How far the ground is from the light in the renders, in Oklab times 100, over
blocks of 4 by 4 pixels, *measured*:

| Playfield palettes | Distance |
|---|---|
| 2, in Mega Drive colours | 3.86 |
| 2, as it is on a Super Nintendo | 3.20 |
| 2, with fitted colours | 2.05 |
| 4, with fitted colours | 1.40 |
| 7, with fitted colours | 1.37 |

The game's colours are brighter than the renders on purpose, so nearer is not better here.
The numbers say that past 4 there is nothing left to gain in fidelity.

## What it would take

A stage would keep its palettes, and could name up to 4
**variants**: one of the 4 with some colours replaced. Placing a tile or a sprite in a
variant adds to its palette number; a Mega Drive ignores that and shows the original.
No picture is packed twice, and a game needs no code for each machine.

| Where | Change |
|---|---|
| `rivet-compiler`, `docs/language.md` | a way to name variants in a stage and to place with one |
| `rivet-assets` (`palette.rs`, `packer.rs`) | variants in the palettes of `Target::cell_palettes` and `sprite_palettes` that a stage leaves free |
| `rivet-m68k` | drop the variant |

To be decided first: the syntax, and whether `SetColor` reaches a variant.
