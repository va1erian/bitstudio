# The levels, and how one is built

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · **World** · [Production](production.md) · [Reviews](reviews.md)

## What a level is made of

A level is about three **sections**, and a section is one map. Between two of them is a door, a lift or
a shaft: one short fade, in which the next one is read.

| | Cells of 8 pixels | Scrolls | |
|---|---|---|---|
| wide | 256 x 32, as today | sideways | most of them |
| tall | 32 x 128 | up and down | shafts, the tower, the Line |
| a room | 32 x 28 | not at all | most bosses |

**Wide or tall, never both.** A playfield is 64 x 32 cells, so whatever scrolls has to be drawn just before it
is seen. In one direction that is what `world.rv` does today. In both at once it would be the most expensive thing
in the game. **Tall is the harder one:** sideways 22 columns or more wait outside the picture, and upwards only four rows. So a tall
section is half as wide, what stands beside it on a wide screen is drawn once, and the camera follows a fall at 4 pixels a frame, no faster.

**A section has four rooms:** safe, dangerous, mixed, turned around. It has three to five beacons, one thing
that is remembered, and one thing that moves in the background. On paper it is one sentence, which has a verb of the cable
in it. If it has none, it is not built.

**Blocks are 16 pixels** and not 8, as they were at first. That makes a map
[a quarter as large](production.md#room-for-an-hour). Today's level is laid out on that grid already.

## The 20 levels

Par is a target. "S" is the number of sections, T a tall one.

| | Level | S | Par | In one sentence |
|---|---|---|---|---|
| 1-1 | Rooftops | 3 | 1:40 | swing across a street, then across one with washing on it, then without touching the washing |
| 1-2 | The Cranes | 3 | 1:40 | reel in while swinging, and be thrown over a tower that cannot be climbed |
| 1-3 | The Machine | 3 | 1:40 | over the wall, around the watchmen, and then the level of today |
| 2-1 | Dry Dock | 3 | 2:20 | pull ships open and walk through them |
| 2-2 | The Gantry | 3 | 2:20 | ride cranes over the mud, with the cable never at the length one would like |
| 2-3 | High Water | 3 | 2:20 | wait for the sea, or be faster than it |
| 3-1 | The Cage | 3, 1 T | 2:20 | down the shaft from lamp to lamp, remembering what one saw |
| 3-2 | The Seam | 3 | 2:20 | trip drills on beams that hold for a second |
| 3-3 | The Wheels | 3 | 2:20 | wind oneself up, and let the cable do the rest |
| 4-1 | The Rope Walk | 3 | 2:30 | tie a bowstring, and be the arrow |
| 4-2 | Kite Weather | 3, 1 T | 2:30 | climb a wall that has no hold, on kites that one brings along |
| 4-3 | The Gale | 4 | 2:30 | four roofs against the wind and one with it |
| 5-1 | The Lobby | 3, 1 T | 2:20 | be the weight on the other end of a lift |
| 5-2 | Lost Property | 3 | 2:20 | half a cable, among ten thousand umbrellas |
| 5-3 | The Winding Stair | 3, 3 T | 2:20 | up, with everything one knows, past one beacon that rings |
| 6-1 | Unmoored | 3 | 2:30 | cross roofs that come off when one has used them, or tie them down in time |
| 6-2 | The Way Back | 5 | 2:30 | world 1 from right to left, in the dark, up to the first roof of the game |
| 7-1 | The Main Line | 3, 3 T | 2:10 | climb until there is no weather |
| 7-2 | Two Hands | 3 | 2:10 | teach somebody to open its hand |
| 7-3 | The Far End | 3 | 2:10 | the caves of the moon, together |

These are 63 sections. The five of 6-2 are maps of world 1, so 58 are built for levels. The race takes two more, and the
tower that tips over is a tall one, played downwards again. Together that is **60 maps**, and about 12 rooms for bosses and scenes.

**World 1 is built for both directions** from the start: every gap needs a hook that can be reached from its right side too.

Today's level takes 26 seconds without a wasted step, and took a person [59 with five falls, and later 41 with one](production.md#the-first-time-by-a-person), and world 1 has 33 for a section. Other worlds have about 45. Both are
checked with a person and a clock [before any section is drawn](production.md#to-be-tried-first).

## The seven places

Each is a stage of its own: one sheet of blocks, one painted backdrop, one sky, one song, and one colour that belongs
to it alone.

| | Sky | Blocks | In the backdrop | What only this place has |
|---|---|---|---|---|
| Dusk City | violet to orange, as today | hull, beam, glass *(there)* | the machine, and windows that light up | washing |
| Low Water | grey green, wide and empty | planks, rust, wet stone | ships on their sides | the mark on the harbour wall |
| The Deep Line | none | rock, timber, rails | lamps far off, and Sheave's circles | darkness |
| The Windworks | clear, cold blue | sailcloth, stone, brass | mills that turn, clouds in three speeds | everything leans |
| Halyard's Tower | the same dusk as at first, from above | marble and brass, labelled | windows, and in each the moon a little larger | order |
| Loose City | black and silver | those of world 1, in other colours | the city, in pieces, going up | the moon's light, from the side |
| The Line | dark blue to black, with stars | rope, ice on rope, moon rock | the world, round, getting smaller | silence |

- **The painter's job** goes on as it does now: models in Blender, reduced to tiles by `tools/tether_art`.
  Each place gets a file for its pieces and one for its city.
- **The cells of the levels** are in the tool, as all maps of a place share one sheet, and only the tool knows which pieces it has
  room for. What is placed in a map is not: beacons, cells and drones are put there with the editor, and the tool keeps them.
  As its cells are blocks of 16 pixels, the map editor of BitStudio can draw a level, with the comments `# block 16` and
  `# snap 16`, and what stands in it is placed there as today.
- **The moon** is a part of the backdrop, painted once for each world. Its lamp is one sprite of 8x8.

## The map

One painted picture of the coast, with the four Lines going up out of it. Where one has been, the windows are lit.
Left and right go from level to level, and each shows its par, the best time and its cells. The four lines
are slack or tight as the story has it. From world 3 on the upper edge of the picture is the lower edge of the moon.
